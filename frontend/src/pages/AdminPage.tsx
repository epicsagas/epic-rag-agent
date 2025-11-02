import { useState } from 'react';
import { Link, useNavigate } from 'react-router-dom';
import { ArrowLeft, Upload, FileText, Settings } from 'lucide-react';
import DocumentUpload from '../components/admin/DocumentUpload';
import DocumentList from '../components/admin/DocumentList';
import ConfigEditor from '../components/admin/ConfigEditor';

type Tab = 'upload' | 'documents' | 'config';

export default function AdminPage() {
  const [activeTab, setActiveTab] = useState<Tab>('documents');
  const navigate = useNavigate();

  const tabs = [
    { id: 'upload' as Tab, label: 'Upload', icon: Upload },
    { id: 'documents' as Tab, label: 'Documents', icon: FileText },
    { id: 'config' as Tab, label: 'Configuration', icon: Settings },
  ];

  return (
    <div className="min-h-screen bg-background">
      <div className="border-b bg-card">
        <div className="max-w-7xl mx-auto px-6 py-4">
          <div className="flex items-center justify-between mb-4">
            <button
              onClick={() => navigate('/chat')}
              className="flex items-center gap-2 text-muted-foreground hover:text-foreground transition-colors"
            >
              <ArrowLeft className="w-4 h-4" />
              Back to Chat
            </button>
            <h1 className="text-2xl font-bold text-foreground">Admin Dashboard</h1>
            <div className="w-24" /> {/* Spacer for centering */}
          </div>

          <div className="flex gap-4 border-b -mb-px">
            {tabs.map((tab) => (
              <button
                key={tab.id}
                onClick={() => setActiveTab(tab.id)}
                className={`flex items-center gap-2 px-4 py-2 border-b-2 transition-colors ${
                  activeTab === tab.id
                    ? 'border-primary text-primary'
                    : 'border-transparent text-muted-foreground hover:text-foreground'
                }`}
              >
                <tab.icon className="w-4 h-4" />
                {tab.label}
              </button>
            ))}
          </div>
        </div>
      </div>

      <div className="max-w-7xl mx-auto px-6 py-8">
        {activeTab === 'upload' && <DocumentUpload />}
        {activeTab === 'documents' && <DocumentList />}
        {activeTab === 'config' && <ConfigEditor />}
      </div>
    </div>
  );
}
